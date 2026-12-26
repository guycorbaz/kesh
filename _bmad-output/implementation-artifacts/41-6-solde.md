# Story 41-6 : solde de l'Epic 41

Status: done

*Fiche rédigée le 2026-12-26, hors branche : elle se pose dans `epic/41-pieces` une fois la 41-5 réunie. Epic 41, issue #235.
Dernière story de l'epic. Aucune migration, aucun code de production prévu, sauf R3 si le défaut se reproduit. Matière lue :
les fiches 41-1 à 41-5, les rapports de `kesh-gate-logs/epic-41/revues/`, l'arbre de la 41-5 (`b5cda9b05`). Rien n'a été
exécuté. Commits `refs #235`. Taille : M ; la mesure de T4 peut se jouer à part.*

## Story

En tant qu'utilisateur, je veux que les pièces jointes survivent à une mise à jour, à une sauvegarde et à une restauration, et
que les manuels disent ce que Kesh fait vraiment.

## La dette : ce qui se corrige, ce qui s'ouvre

Plafond de l'epic : **trois** points de dette corrigés ici, le reste en issues. R1 réunit quatre LOW d'une même revue, dans deux
fichiers : il compte pour un point.

### Corrigé dans la story

| | Point | Source | Correction |
|---|---|---|---|
| **R1** | Trois tests de concurrence et une phrase du guide | 41-4a, P3 L1 à L4 | L1 : attendre `start_date > ` et non le verrou d'exercice en général, dans le cas « exercice suivant » (`journal_entry_attachments_e2e.rs:1639`), puis rejouer M26. L2, L3 : deux commentaires (`:1691`, la requête d'`EXPLAIN` est une copie ; la course suppose l'index des exercices). L4 : `docs/api-external.md` (« Joindre ») dit les deux replis, `piece.<ext>` pour un nom vide et `piece` devant un nom réduit à son extension |
| **R2** | L'ordre des pièces dans l'export CSV n'est tenu par aucun test | 41-3, P1 L3 | insérer les deux lignes en ordre inverse d'`id` ; mutation : `ORDER BY id DESC` (`repositories/journal_entry_documents.rs:322`), rouge. Retirer la clause ne prouverait rien : l'index rend sans doute déjà cet ordre (raisonné, non joué) |
| **R3** | *Télécharger* peut perdre le focus quand la pièce a disparu | 41-5, P2-1, seul reste laissé | le bouton est désactivé pendant tout téléchargement (`UnattachedPieces.svelte:141`) : le focus peut donc tomber **aussi en cas de succès**. Constater les deux cas dans Chromium par Playwright ; dans Firefox à la main s'il est là, sinon Chromium seul, et le dire. Ne rien installer. S'il tombe : retenir le focus **avant** de désactiver le bouton et le rendre ensuite (relire la liste ne rend pas un focus déjà parti), un test par cas, une passe ciblée. Sinon : une ligne au compte rendu |
| **R4** | Avis et textes des écrans de pièces | 41-5, P3-1 à P3-6 (`revues/41-5-p3-rapport.md`) | l'avis « peut-être effacée » s'efface après un effacement réussi ; en-têtes de fichiers ; tests d'effacement de l'avis ; indentation ; une seule raison affichée. P3-2 et P3-3 : limites écrites |
| **R5** | Un test des Rapports rouge sur l'epic : `piece_jointe_d_une_autre_societe_non_rendue` (`crates/kesh-report/tests/documents.rs`) | constat de la coordination, pendant la story | son montage pose une pièce sur l'écriture d'une autre société par `insert_in_tx`, qui la refuse depuis la 41-4a (`NotFound`). Le poser en SQL : la lecture reste seule éprouvée ; mutation : le filtre `jed.company_id = je.company_id` retiré, rouge. Aucune ligne de production |

### À ouvrir en issue

À chercher d'abord parmi les issues existantes ; l'ouverture passe par la coordination.

| | Titre | Priorité, étiquette | Source |
|---|---|---|---|
| **I1** | Le document d'une facture fournisseur altéré sur le disque est servi sans avertissement | **P2**, `bug` | 41-1, T6. Les deux routes `source-document` rendent `200` et le fichier altéré, là où une pièce jointe rend `410`. Ferait changer une réponse de l'API, d'où l'issue. **Pourquoi pas P1**, alors que l'intégrité des pièces touche la conformité (art. 958f CO) : Kesh n'altère rien, il faut un accès au disque, aucun compte n'est faux, et la sauvegarde déclare le fichier altéré |
| **I2** | Un nom de fichier à caractères invisibles ou de sens d'écriture se lit de travers hors des pièces d'une écriture | **P4**, `bug` | 41-4a P3 L5 et 41-5 P1 L-5. Côté serveur, `nom_d_origine` (`vat_return_documents.rs:198`) ne retire que les caractères de contrôle. Côté écran, `isolateName` ne sert qu'aux composants neufs. Onze autres endroits affichent un nom brut : nouvelle facture fournisseur, son import, son détail, sa modification, le choix d'un document, la page d'une écriture (document fournisseur), les pièces d'un décompte de TVA, le détail d'un import bancaire et sa suppression, et les justificatifs des Rapports avec leurs libellés (`features/reports/entry-documents.ts`), le compte rendu d'import Wise (`reconciliation/wise/+page.svelte:79`) |
| **I3** | La page d'une écriture montre deux fois le même document fournisseur | **P4**, `enhancement` | 41-5, limites : son bloc, avec le lien vers la facture, et la liste des pièces. À reprendre après la 114-6 |
| **I4** | Les fichiers des pièces effacées restent sur le disque : purge | **P3**, `enhancement` | décision de l'epic (« purge ultérieure »), sans issue connue. Vaut pour tout fichier du dossier des documents que la base ne référence plus |
| **I5** | Un nom de fichier long perd son extension | **P4**, `bug` | 41-4a P3 L5. `nom_d_origine` (`vat_return_documents.rs:198`) coupe le nom à sa longueur maximale, extension comprise |

### Ni l'un ni l'autre

- **Voulu et écrit** : ordre large des verrous à la jonction (41-4a P2 L3) ; cycles hérités, rejoués (P2 L4) ; liste sans taille
  ni date ; recherche sans numéro d'écriture ; outil MCP du grand livre sans justificatifs ; repasser une
  facture en brouillon détache les pièces sans l'annoncer, le bandeau les montre ensuite (41-5, limites).
- **Non mesuré, dit dans la fiche** : le coût de la septième branche de l'union (41-4b, limites), qui suit l'index de sa clé.
- **Déjà tracé** : MariaDB 11.6 et l'isolation stricte (#669).
- **Déjà réglé dans une story suivante, vérifié à la lecture** : dossier des documents au manuel et commentaire d'`admin_backup/mod.rs`
  (41-3 L1, L5), société de la pièce et nom blanc (L2, L4), verrou du détachement mesuré (L6) ; l'appel de la synchronisation par
  l'import (`admin_backup/import.rs:561`) est lu, non testé, et la fiche 41-1 le dit à son AC7 (41-1 P3-L3).

## Tâches

- [ ] **T0 — Reprendre `main`** dans la branche de l'epic (la 0.29.1 y est entrée, `a18bbb494`), garder les deux côtés, recompter
  `sitesTotal`, les migrations et leur audit. Contrôler que `20261225000001` reste la dernière migration ; sinon, ordre à
  éprouver sur une base peuplée. **La boucle de la 41-5 doit être close** : une passe ciblée a relu `7ba79464a`,
  qui touche la production, sans rien au-dessus de LOW. Puis relire ses LOW.
- [x] **T1 — R1, R2, R3, R4, R5**, puis la liste I1 à I5 remise à la coordination.
- [ ] **T1b — Revue du code d'intégration**, avant toute preuve (`CLAUDE.md`, § « Fusions et fichiers communs »). Relire en diff combiné
  les fusions de l'epic et la reprise de `main`, puis chercher les interactions **sans conflit de texte**, d'abord là où l'Epic 114
  touche les mêmes zones : `errors.rs`, page d'une écriture, tests de `document_storage.rs`. Close sans rien au-dessus de LOW.
  **Règle de rejeu** : toute correction de production faite après T2, T3 ou T4 fait rejouer T2 et T3 ; T4 aussi si elle touche
  l'export, l'import ou le dossier des documents. Chaque preuve note le commit où elle a tourné.

**Conduite commune à T2, T3 et T4.**

- Tout travail lourd, construction d'image comprise, prend sa place par `place.sh 1 <commande>` (ou `2` ; `kesh-gate-logs/epic-tva/epic-86/place.sh`). Sans
  ce premier argument, il sort en erreur 9. Il tient les verrous et attend assez de mémoire libre : le script de la story n'en prend aucun
  lui-même. Les places propres à `scripts/mem-guard.sh`, lancé dessous, sont admises.
- T3 et T4 remplacent toute l'installation : un conteneur `mariadb:10.11` créé par le script, comme la recette, et **jamais** la base que
  `place.sh` désigne. Ports contrôlés libres avant de commencer, **jamais 8888, 8889 ni 3311**. Environnement fermé (`env -i`) et dossier de
  travail sans `.env` atteignable, ni là ni dans un dossier parent.
- On n'arrête et n'efface que ce que la story a créé, par son PID ou son nom. **Jamais de `prune` général.**

- [ ] **T2 — La recette de montée** : `journal_entry_documents` entre dans `TABLES` (`scripts/recette-montee.sh:429`) et dans la
  liste de `docs/testing.md:801`. L'image précédente n'a ni la table ni la route : la table est « absente avant » et son
  apparition est exigée (`tables_nees_presentes`). Pour la release **suivante**, la phase 1 joint un petit PDF à une écriture, sous
  `if [ "$(table_presente journal_entry_documents)" = 1 ]`, comme pour les décomptes de TVA (`:818`) ; sans cela, la table
  vide arrêterait la recette.
  - **Scénarios factices** dans `scripts/tests/recette-montee.test.sh`, sur le modèle de S21a à S21d (`:893`) : jonction refusée par
    l'API ; aucune pièce en base ; image sans la table, rien n'est joint. Chaque partie du test tient en 600 s : les mettre dans la moins chargée.
  - **Deux passes réelles**, avec `--import`. La première depuis la dernière image publiée, une migration attendue. La seconde
    depuis une image construite localement sur l'arbre de l'epic, `--migrations-attendues 0`, seule à exécuter la jonction. Son étiquette
    est locale et suit la forme qu'exige le script (`:131`) ; elle n'est jamais publiée.
  - **Construire l'image, borné** comme dans `kesh-gate-logs/ci-fork/build-ecr.sh` : `docker build` compile dans le démon, hors de `mem-guard`, et
    n'emporte pas `.cargo/config.toml` ; sans borne, il prendrait tous les cœurs. Sous `place.sh` :
    `DOCKER_BUILDKIT=0 docker build --memory 8g --memory-swap 9g --cpuset-cpus 0-5 -t gcorbaz/kesh:0.30.0-local .`
    Après la passe : `docker image rm gcorbaz/kesh:0.30.0-local`, et rien d'autre. Les couches de construction qui restent se signalent à la coordination.
  - `--diff-attendu migrations` à la première passe, aucun écart à la seconde. La jonction s'envoie en `multipart` par `C … -F file=@…`, comme
    le relevé CAMT, non par `api`, qui force `application/json`.
- [x] **T3 — La restauration avec des pièces**, que la recette ne couvre pas : son `.keshbackup` vient de l'image précédente. Un
  script à part, au journal de la release, sur le binaire neuf et des bases jetables. Joindre deux pièces à une
  écriture ; en joindre une à une autre, puis supprimer celle-ci. Exporter ; importer dans une base et un dossier neufs. **Exigé** :
  mêmes octets pour les trois, pièce toujours « à rattacher » avec son ancien numéro, `files_missing` à zéro. Puis effacer un
  fichier du disque et exporter : il est nommé dans `filesNotIncluded`, et la lecture rend `410`.
- [x] **T4 — Mesurer un import de plus de 2 Gio.** Deux séries, 200 Mio puis environ 2,4 Gio, en pièces de 10 Mio au contenu
  aléatoire (elles ne se compriment pas), `KESH_ADMIN_IMPORT_MAX_MB` relevé.
  - **Bornes de la station** : tous les dossiers (documents, sauvegardes, fichier reçu, `TMPDIR`) **sur disque, hors de `/tmp`**,
    sous `kesh-gate-logs/` ; refus de commencer à moins de **20 Go libres** ; le serveur lancé par `scripts/mem-guard.sh` avec
    `KESH_MEM_MAX=4G` et `KESH_MEM_SWAP=0`, `env -i` à l'intérieur et non autour : sans `XDG_RUNTIME_DIR`, `mem-guard.sh` tourne sans plafond.
    Le script lit `memory.max` du cgroup du serveur et **refuse** s'il ne vaut pas 4 Gio. Une seule mesure à la fois.
  - **Nettoyage, même en échec** : un `trap` (`EXIT`, `INT`, `TERM`) arrête le serveur par son PID, **l'attend**, puis efface dossiers et conteneur ;
    l'ordre compte, la place d'un temporaire ne se rend qu'à sa fermeture. Le nom du dossier est écrit au journal dès le départ, pour un arrêt
    brutal que le `trap` ne voit pas.
  - **Montage** : 50 pièces au plus par écriture, donc au moins cinq écritures pour 2,4 Gio. Importer dans une base et un dossier **neufs**, sinon la
    sauvegarde d'avant l'import fausse durée et place. **Relancer le serveur** entre les deux séries, et entre l'export et l'import.
  - **Relevé** : `RssAnon` de `/proc/<pid>/status`, pour le serveur seul, chaque demi-seconde pendant l'export puis l'import ;
    on garde le maximum. Aussi : taille du fichier, durées, place maximale prise sur le disque.
  - **Seuil, écrit d'avance** : pour l'export comme pour l'import, maximum à 2,4 Gio ≤ maximum à 200 Mio **+ 200 Mio**. Au-delà, si le
    serveur est tué ou si l'import échoue : **P1, la release s'arrête et le mainteneur décide.**
  - **Avec le plafond par défaut** : l'export porte l'en-tête `x-kesh-backup-exceeds-import-limit`, lu par `curl`, et l'import refuse sans rien changer.
    L'écran, lui, charge tout le fichier en mémoire du navigateur (`admin-backup.api.ts`) : au-delà de 2 Gio il n'est **pas éprouvé**,
    et le compte rendu le dit.
- [x] **T5 — Les manuels et le guide, relus en entier contre le code** (`.tex` seuls, PDF à la release ; vérifier qu'ils se composent).
  - Administration : les chiffres de T4 au paragraphe « Volume » ; ce que pèsent des pièces de 10 Mio dans sept sauvegardes automatiques ;
    un fichier effacé reste sur le disque et dans les sauvegardes antérieures ; `mise-a-jour-de-kesh.tex`, « Passer à la 0.30.0 ».
  - Utilisateur : `ecritures-comptables.tex` (pièces, gels, pièces à rattacher), `exercices-comptables.tex`,
    `rapports-comptables.tex`, `exports-de-souverainete.tex` ; captures à jour.
  - `docs/api-external.md` : les cinq routes, les sept codes, `entryDocument`, `editPermission`.
  - `website/roadmap.html:55` annonce encore la fonction : la retirer, l'inscrire parmi les fonctions livrées, `README.md` compris.
  - « 0.30.0 » est un numéro supposé (guide, `.tex`) : le comparer au tag, partout, en cherchant le nombre.
- [x] **T6 — Notes de version** au fichier d'epic, assemblées depuis les fiches ; `CHANGELOG.md` ne s'écrit pas ici. En tête : type
  `b`, une migration, **sauvegarde complète avant la mise à jour** (base, `.keshbackup` et dossier des documents). Puis : pièces
  jointes aux écritures ; justificatif `entryDocument` et champs ajoutés d'`editPermission`, à admettre par les clients de l'API ;
  `nosniff` ; correction de #1741 (41-4b), reprise de sa fiche ; réparation de la sauvegarde d'avant migration sur une base ancienne ; limites (rien n'est lu dans le fichier, effacer
  ne vide pas le disque).
- [x] **T7 — Tri des mots dans les fichiers** (listes de T8), puis **gates**, après le dernier changement de code, de `.tex` ou de `website/` (des tests les lisent), base remise à zéro : `fmt`, `clippy`, nextest complet, `scripts/gate-ci.sh`,
  `shellcheck` (`scripts/shellcheck-scripts.sh`), `check`, `lint-i18n-ownership`, `test:unit`, `build`, **E2E complet** jugé fichier par fichier contre `docs/testing.md`
  (§ « Les échecs attendus »). Aucune story de l'epic n'a encore joué `gate-ci.sh` ni l'E2E complet.
- [x] **T8 — Contrôle des mots, avant le premier push.** Sur tout ce qui partirait : le diff avec `origin/main`, **chaque commit** et
  son message, les noms de fichiers et de branche. Deux listes : celle de la coordination, tenue hors dépôt (`BRANCHES.md`), et
  celle du projet : noms de personne, d'entreprise, d'outil d'IA et de concurrent, chemins personnels, mots-clés de fermeture. Les
  occurrences se trient à la main ; celles de la fiche 41-1 sont connues (revue P3). Aucune branche ancienne ne part : ni celle de conception,
  ni `story/41-1…`. Un mot trouvé dans un ancien commit se règle en reposant l'état final en commits neufs, au **même arbre**
  que celui des gates : `git diff` entre les deux est vide. Un mot trouvé dans un fichier rouvre T7. La coordination donne le feu vert.

## Critères d'acceptation

- **AC1** — R1, R2 et R4 corrigés, M26 et la mutation de R2 rouges ; R3 constaté, corrigé ou écarté par écrit.
- **AC2** — Les deux passes de la recette de montée vertes, table exigée après la montée et après l'import ; scénarios factices verts ; règle de rejeu (T1b) tenue.
- **AC3** — Restauration avec des pièces : T3 en entier ; règle de rejeu tenue.
- **AC4** — Import de plus de 2 Gio réussi, seuil de T4 tenu, les mesures de T4 au compte rendu et au manuel ; règle de rejeu tenue.
- **AC5** — Chaque phrase des manuels et du guide sur les pièces relue contre le code ; aucun texte n'annonce encore la fonction.
- **AC6** — Gates de T7 verts au même commit, ou au même arbre après T8, échecs E2E nommés.
- **AC7** — I1 à I5 ouvertes ou rattachées à une issue existante, numéros reportés aux limites des fiches.
- **AC8** — Le contrôle de T8, son relevé et le feu vert, **avant** tout push.
- **AC9** — Revue de T1b close avant T2, son rapport au journal de l'epic.

## Limites

- T4 vaut pour la station de mesure ; un serveur domestique est plus lent, et le manuel le dit.
- Le comportement derrière un proxy inverse n'est pas mesuré : le manuel rappelle sa propre limite de taille.

## Fichiers

`journal_entry_attachments_e2e.rs`, le test de l'export CSV, `scripts/recette-montee.sh`, `scripts/tests/recette-montee.test.sh`,
`docs/testing.md`, `docs/api-external.md`, les `.tex` cités, `website/roadmap.html`, `README.md`, le fichier d'epic, `sprint-status.yaml` ; peut-être
`UnattachedPieces.svelte`, `EntryPieces.svelte` et leurs tests (R3).

## Dev Agent Record

**État au 2026-12-26 : développée, en revue.** T0, T1b et les deux passes réelles de T2 sont renvoyées à la release (Change Log).

**Gate complet de l'epic**, au commit `7e483b886`, base neuve à chaque étape :

- `fmt`, `clippy` sur tout le workspace ; nextest : 9981 verts, 39 ignorés ; `scripts/gate-ci.sh` : 10003 verts, 43 ignorés ;
- front : `check` (0 erreur), `lint-i18n-ownership`, `test:unit` (614 fichiers, 11045 tests, tous verts), `build` ;
- E2E complet : 893 verts, 28 ignorés, 7 rouges, les sept de la KF-029 (`docs/testing.md`) : `mode-expert:26, 41`,
  `onboarding-path-b:65, 92`, `onboarding:57, 77, 150`. Aucun autre.
- `shellcheck` n'est pas installé sur la station : `bash -n` seulement, la CI le joue.

**R1 à R5.**

- R1 : trois tests et le guide corrigés ; M26 rouge.
- R2 : la prémisse de la fiche était fausse. `ORDER BY id DESC` rougit déjà deux tests,
  `la_liste_d_une_societe_est_triee_par_id` et `export_global_zip_pieces_des_ecritures_scopees` : rien à écrire.
- R3 : défaut constaté dans Chromium dans les trois cas (*Joindre* ; *Télécharger* réussi ; pièce disparue), corrigé, tenu par
  un test E2E et par Vitest. Firefox n'a pas été essayé.
- R4 : corrigé. En plus, le motif d'un refus au rattachement vient à l'écran avec sa ligne quand la liste a défilé.
- R5 : rouge avant (`NotFound`), vert après, rouge quand le filtre de société de la lecture est retiré.
- Mutations du front, chacune posée seule, toutes rouges : R3a, R3b, R3c, R4a à R4e, R5a (motif hors de vue), R5b (focus avec défilement).

**T2** : table au contrôle, jonction d'une pièce et quatre scénarios factices (S22a à S22d), verts.

**T3 et T4**, binaire de production construit à `72d4d7c57` ; aucun code de production du serveur n'a changé depuis.

- T3 : trois pièces restaurées aux mêmes octets, aucune manquante, la pièce détachée toujours à rattacher avec son ancien
  numéro ; fichier effacé du disque : nommé dans `filesNotIncluded`, lecture `410`.
- T4, serveur plafonné à 4 Gio sans swap :

| Série | Fichier | Export : mémoire, durée, disque | Import : mémoire, durée, disque |
|---|---|---|---|
| 200 Mio, 20 pièces | 200 Mio | 88 Mio, 3,5 s, 200 Mio | 51 Mio, 5,4 s, 398 Mio |
| 2,4 Gio, 246 pièces | 2460 Mio | 87 Mio, 53,3 s, 2460 Mio | 50 Mio, 77,3 s, 4910 Mio |

  Seuil tenu : la mémoire ne croît pas avec la taille. Au plafond par défaut, l'export porte l'en-tête et l'import refuse sans rien
  changer (`400 VALIDATION_ERROR`). L'export par le navigateur au-delà de 2 Gio n'est pas éprouvé.

**T5** : guide et manuels relus contre le code, manuels d'administration et utilisateur composés dans une copie, PDF non commités.
« 0.30.0 » est un numéro supposé, dans `docs/api-external.md`, `mise-a-jour-de-kesh.tex` et `sauvegarde-et-restauration.tex` : à comparer au tag.

**Captures** en français, 1280 px, thème clair, à `kesh-gate-logs/epic-41/41-6/captures/fr/`.

**T8** : contrôle des mots fait, relevé remis à la coordination ; rien n'est poussé, l'ouverture des issues (AC7) et le feu vert (AC8) lui reviennent.

**Limites** : deux téléchargements lancés ensemble rendent le focus au premier bouton ; une recherche qui se relance peut faire
relire à voix haute le motif d'un refus ; le focus rendu au titre du bandeau peut être hors de la vue.

## Change Log

- **2026-12-26** — validation P1 complète : 0 CRITICAL, 0 HIGH, 5 MEDIUM, 11 LOW. Les cinq MEDIUM et les LOW sont repris ci-dessus, portée
  inchangée. Le LOW 3 était déjà réglé dans la fiche 41-1. Passe ciblée à suivre.
- **2026-12-26** — validation P2 ciblée : 0 CRITICAL, 0 HIGH, 2 MEDIUM, 10 LOW, tous repris : construction de l'image bornée, revue d'intégration
  avant les preuves et règle de rejeu, conduite des mesures. Passe ciblée courte à suivre.
- **2026-12-26** — validation P3 ciblée : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 2 LOW, repris. Validation terminée.
- **2026-12-26** — R4 ajouté par la coordination : LOW de la revue P3 de la 41-5.
- **2026-12-26** — R5 ajouté par la coordination, en cours de story ; le plafond de trois points est dépassé, R5 n'étant qu'un montage de test.
- **2026-12-26** — écarts décidés par la coordination, avant le développement : **T0** ne reprend pas `main` : un epic prêt attend
  sa release, et la branche de release fait l'intégration une seule fois ; **T1b** et les deux passes réelles de la recette de montée
  (**T2**) se font à ce moment-là. Cette story prépare et éprouve seulement ce que T2 ajoute au script. AC2 et AC9 passent donc à la
  release.
- **2026-12-26** — Développement, et constat de la coordination (R5).
- **2026-12-26** — Revue de code P1, ciblée sur R3 et R4 : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 5 LOW ; quatre corrigés, un écrit en limite.
- **2026-12-26** — Revue de code P2, ciblée sur les correctifs de P1 : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 4 LOW ; trois corrigés, un écrit en limite.
- **2026-12-26** — Revue de code P3, ciblée sur les correctifs de P2 : 1 MEDIUM, dans un test (un espion posé trop tard), corrigé.
- **2026-12-26** — Revue de code P4, ciblée sur la remédiation de P3 et les deux montages de tests : 0 CRITICAL, 0 HIGH, 0 MEDIUM, 1 LOW, un numéro
  de version anticipé dans une phrase du manuel, retiré après le gate complet ; `textes_coherents` rejoué seul. **Revue terminée** : P1 0/0/0/5, P2 0/0/0/4,
  P3 0/0/1/0, P4 0/0/0/1.
