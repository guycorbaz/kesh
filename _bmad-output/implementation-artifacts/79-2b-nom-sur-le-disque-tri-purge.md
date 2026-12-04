# Story 79-2b-nom-sur-le-disque-tri-purge : Le nom sur le disque porte la société ; le tri et la purge se font par l'instant du nom (#1847)

Status: drafted (2026-12-03 ; fille de la 79-2, découpée le 2026-12-03 au soir ; validation P1 à venir, complète, jamais ciblée)

## Story

En tant qu'**administrateur** qui tient plusieurs instances de Kesh,
je veux que les sauvegardes automatiques, d'avant import et d'avant mise à jour **portent le nom de leur société sur le disque**,
et que **la liste et la purge se règlent sur la date lue dans le nom**,
afin de ne jamais confondre deux instances, et qu'un changement de nom de société ne dérange ni l'ordre ni la purge.

- Issue : [#1847](https://github.com/guycorbaz/kesh/issues/1847) (P3, `enhancement`). **Epic 79**, release qui suit la v0.23.1 (numéro provisoire).
- **Fille de la 79-2** (statut `split`), avec la **79-2a** (nom au téléchargement). **Les deux filles sortent dans la même release** (décision du Project Lead du 2026-12-03). **Dépend de la 79-2a**, qui pose `jeton_de_societe`, `nom_de_la_societe`, `nom_de_la_sauvegarde_complete` et la première version de `instant_du_nom_sauvegarde` : la 79-2b s'écrit après elle, sur sa branche.
- **Domaine des sauvegardes : tout défaut de purge ou de reconnaissance est un P1** (CLAUDE.md, § *Ce qu'impose la production*). **Gate complet obligatoire**, y compris en cours de boucle de revue.
- **Aucune migration** : `last_success_file` et `last_complete_file` sont en `varchar(255)`, le plus long nom d'une sauvegarde automatique fait au plus 61 caractères. `kesh_version_min_required` ne bouge pas.
- **Modules touchés** : `kesh-api` seul en production (`auto_backup.rs`, `pre_upgrade_backup.rs`, `routes/admin.rs`, `routes/backup_schedule.rs`, `util.rs`) ; le frontend n'a aucun code de production à changer (il affiche `backup.name` et suit l'ordre du serveur). Un module, sous la borne de cinq.

## Décisions du Project Lead (2026-12-03) qui fondent cette fiche

- **Le nom de la société entre dans le nom sur le disque** des sauvegardes automatiques, d'avant import et d'avant mise à jour. Motif : avec plusieurs instances, éviter de confondre les fichiers. Le téléchargement garde le nom lisible de la 79-2a.
- **Les deux formes de nom sont reconnues** (ancienne et nouvelle) : liste, téléchargement et purge. Aucun effacement manuel : la règle de conservation purge les anciens fichiers à mesure que les nouveaux arrivent, et les deux formes se comptent ensemble.
- **Tri et purge par l'instant lu dans le nom**, jamais par l'ordre alphabétique ; **la sauvegarde la plus récente est en haut de la liste.**
- **Reconnaissance de l'ancienne forme** (décision du 2026-12-03 au soir) : **permanente** pour les sauvegardes d'avant import et d'avant mise à jour, que Kesh ne purge jamais ; **pour les sauvegardes automatiques**, le code de transition se retire **six mois après la release** (une issue de dette est à ouvrir par l'orchestrateur, avec cette échéance).
- **Un dossier de sauvegardes par instance** : le manuel d'administration le demande, et dit que la purge compte ensemble **toutes** les sauvegardes du dossier. Le Project Lead fait déjà ainsi ; le nom de société dans le fichier reste une prudence de plus.

## Les formes de nom

| Type | Ancienne forme (reconnue) | Nouvelle forme (écrite) |
|---|---|---|
| automatique | `kesh-auto-<AAAAMMJJTHHMMSSmmm>Z.keshbackup` | `kesh-auto-<société>-<AAAAMMJJTHHMMSSmmm>Z.keshbackup` |
| d'avant import | `kesh-pre-import-<AAAAMMJJTHHMMSSmmm>-<pid>-<n>.keshbackup` | `kesh-pre-import-<société>-<AAAAMMJJTHHMMSSmmm>-<pid>-<n>.keshbackup` |
| d'avant mise à jour | `kesh-pre-upgrade-<AAAAMMJJTHHMMSSmmm>Z-<de>-to-<vers>.keshbackup` | `kesh-pre-upgrade-<société>-<AAAAMMJJTHHMMSSmmm>Z-<de>-to-<vers>.keshbackup` |

- **`<société>`** : le jeton de `jeton_de_societe` (79-2a : minuscules, `[a-z0-9-]`, 20 caractères au plus, sans tiret initial ni final, repli `installation`). L'instant reste **en UTC à la milliseconde**.
- **Expressions régulières** : base proposée `^kesh-auto-(?:<jeton>-)?[0-9]{8}T[0-9]{9}Z\.keshbackup$` (idem pour `NOM_PRE_IMPORT`, l. 75, et `NOM_PRE_UPGRADE`, `pre_upgrade_backup.rs:67-71`), avec `<jeton>` = `[a-z0-9]` puis au plus 18 caractères de `[a-z0-9-]` finissant par `[a-z0-9]` (un caractère s'il est seul) : **refus d'un jeton vide (`kesh-auto--2026…`), d'un tiret initial ou final**. Le jeton est en minuscules, alors que `T` et `Z` sont des capitales : l'instant se lit sans ambiguïté **depuis la fin du nom** ; capturer le jeton et l'instant plutôt que découper à la main. Un jeton fait de chiffres (`2024`) reste lisible pour la même raison.
- **`instant_du_nom_sauvegarde(nom) -> Option<DateTime<Utc>>`** (79-2a) est étendue aux **six formes** ; c'est **la seule lecture de l'instant**, partagée par la liste, la purge, le téléchargement et le seuil d'espace (DRY).

## Constat, vérifié au code de `origin/main` (fb291efc2)

**`auto_backup.rs`**
- `NOM_AUTO` (l. 69) et `NOM_PRE_IMPORT` (l. 75) ne reconnaissent que l'ancienne forme.
- `nom_de_sauvegarde(now)` (l. 627) ne prend pas de jeton.
- `run_once` (l. 718) ne lit pas la société ; ses appelants sont la boucle de fond (l. 860) et `run_backup_now`.
- **`appliquer_la_retention` (l. 571-595) est le site critique** : `noms.sort()` (l. 580) trie par **ordre alphabétique**.
- `lister_les_sauvegardes` (l. 379-410) trie par `modified` (mtime) puis par nom.
- `supprimer_les_partiels*` (l. 462-530) travaille au préfixe (`kesh-auto-`, `kesh-pre-import-`, `kesh-pre-upgrade-`) : les nouveaux noms passent sans changement, à prouver par un test.

**`routes/admin.rs`, l. 723-724** : nom d'avant import, écrit par `Utc::now().format("%Y%m%dT%H%M%S%3f")` (exemption `admin.rs = 1` de `date_du_jour_garde.rs` ; à recompter si l'écriture change).

**`pre_upgrade_backup.rs`** : `NOM_PRE_UPGRADE` (l. 67-71) ; `nom_de_fichier(now, de, vers)` (l. 342) ; `plus_grande_sauvegarde` (l. 248-256) emploie `NOM_AUTO` et `NOM_PRE_UPGRADE` pour le seuil d'espace disque ; tests (`pre_upgrade_backup/tests.rs`, l. 421 et 956-970).

**`routes/backup_schedule.rs`** : `download_backup` (l. 250-298), `kind.nom_valide`.

**Manuel d'administration FR** : l. 2678 (rétention : « jamais un fichier déposé à la main »), l. 2623 (d'avant import), l. 2704 (d'avant mise à jour).

## Règles de la purge et du tri (domaine P1)

- **R1 — le tri alphabétique ne reste nulle part.** Un jeton qui commence par des chiffres trompe l'ordre alphabétique (`kesh-auto-2024-immo-20261203T…Z` passe avant `kesh-auto-20251231T…Z`) : le fichier le plus récent serait purgé le premier ; un jeton en `z…` ne serait jamais purgé. La rétention et la liste trient **par l'instant lu dans le nom**, puis, à instant égal, par le nom.
- **R2 — tous les jetons se comptent ensemble**, ancienne forme comprise : un changement de nom de société ne laisse aucun fichier échapper à la rétention (le disque se remplirait).
- **R3 — la purge compte toutes les sauvegardes du dossier**, sans distinguer les jetons : deux instances qui partageraient un même `auto/` se purgeraient l'une l'autre. D'où la règle du manuel : **un dossier de sauvegardes par instance** (décision du Project Lead).
- **R4 — un nom qui suit l'une des formes est une sauvegarde automatique**, même s'il a été copié à la main : `kesh-auto-copie-20261024T010203045Z.keshbackup` est reconnu comme celle de la société `copie` et sera purgé. La promesse du manuel (« jamais un fichier déposé à la main ») est **réécrite** : seul un nom qui ne suit **aucune** des deux formes est épargné.
- **R5 — un nom reconnu dont la date est impossible** (`20251399T256199999Z`) n'est **ni compté ni supprimé** (principe existant « en garder plus, jamais moins », C-31-1-88) et la liste le met **en dernier**. Le téléchargement le sert sous son nom du disque, réponse 200 (79-2a).
- **R6 — la protection par nom** (`last_complete_file`, souvent à l'ancienne forme après la mise à jour, et le fichier qui vient d'être écrit) reste l'**égalité exacte du nom** : **aucun nom n'est normalisé**. Les fichiers en surplus sont pris **dans l'ordre des instants** : un fichier protégé ancien n'entraîne jamais la suppression d'un fichier plus récent.
- **R7 — l'ancienne forme se reconnaît en permanence pour les sauvegardes d'avant import et d'avant mise à jour** (aucune purge automatique : leurs anciens noms ne disparaîtront jamais d'eux-mêmes) ; elle est écrite ainsi au code (commentaire) pour qu'aucune passe future ne la retire. **Pour l'automatique**, le code de transition se retire six mois après la release (issue de dette à ouvrir par l'orchestrateur).
- **R8 — la lecture du nom de la société ne fait jamais échouer une sauvegarde.** `run_once` lit le nom sur `state.pool` ; sur erreur : jeton `installation` et `tracing::warn!`, jamais d'échec de la sauvegarde automatique. **La sauvegarde d'avant mise à jour** lit le nom **avant les migrations**, sur le schéma de la version de départ : **requête brute** (`SELECT name FROM companies ORDER BY id LIMIT 1`), jamais le `Company` typé de `kesh-db`, qui peut nommer des colonnes encore absentes ; **toute erreur de cette lecture donne le repli `installation`**, jamais un `Refus` (un `Refus` empêcherait Kesh de démarrer).

## Critères d'acceptation

- **AC-1** — Les trois écrivains (`run_once`, nom d'avant import de `admin.rs`, `nom_de_fichier` d'avant mise à jour) posent la **nouvelle forme** du tableau, avec le jeton de `jeton_de_societe` et **un seul instant** pour le jeton comme pour l'horodatage ; **un seul jeton, calculé par la même fonction** pour les quatre écrivains (79-2a comprise : export, téléchargement, automatique, d'avant import, d'avant mise à jour).
- **AC-2** — `NOM_AUTO`, `NOM_PRE_IMPORT` et `NOM_PRE_UPGRADE` reconnaissent **les deux formes**, refusent un jeton vide, un tiret initial ou final, des capitales, un `.partial` et des chiffres en trop (l'existant de la l. 1127). `plus_grande_sauvegarde` voit les deux formes : le seuil d'espace se calcule sur le plus gros fichier, quelle que soit sa forme.
- **AC-3** — `appliquer_la_retention` trie par l'instant lu dans le nom (R1), compte tous les jetons et les deux formes ensemble (R2), respecte R4, R5 et R6 ; **elle ne supprime jamais un fichier plus récent qu'un fichier conservé** (hors fichiers protégés).
- **AC-4** — `lister_les_sauvegardes` rend **la plus récente en tête**, pour l'automatique comme pour la pré-import, par l'instant du nom (non le mtime) ; un nom à date impossible vient en dernier (R5).
- **AC-5** — Le téléchargement (79-2a) lit l'instant par `instant_du_nom_sauvegarde` et rend `kesh-installation-<société>-<date>-<HHMM>` pour **les quatre formes** reconnues (automatique et d'avant import, ancienne et nouvelle) ; l'audit garde le nom du disque.
- **AC-6** — La lecture de la société ne fait échouer ni `run_once` ni le démarrage (R8) : jeton `installation`, sauvegarde écrite.
- **AC-7** — Les fichiers partiels : `supprimer_les_partiels*` nettoie un `.partial` de chaque nouvelle forme et laisse les sauvegardes intactes.
- **AC-8** — **Manuel d'administration FR** (`docs/manual/fr/admin-manual.tex`), phrases de **25 mots au plus**, sans « depuis la version X » ; chaque règle visible s'y écrit (CLAUDE.md, décision du 2026-12-01) :
  - **l. 2678 (rétention)** : la forme exacte `kesh-auto-<société>-AAAAMMJJTHHMMSSmmmZ` ; l'ancienne forme (sans société) reste reconnue et se purge comme l'autre ; la purge compte **ensemble toutes les sauvegardes du dossier**, quelle que soit la société du nom ; le tri et la purge se règlent sur **la date lue dans le nom** ; un changement de nom de société ne change rien ; un fichier dont la date du nom est impossible n'est ni compté ni supprimé ; « jamais un fichier déposé à la main » **réécrit** : seul un nom qui ne suit aucune des deux formes est épargné (R4) ;
  - **un dossier de sauvegardes par instance** : ne jamais partager `backup/` entre deux instances (R3) ;
  - **liste** : la sauvegarde la plus récente est en haut ;
  - **société illisible ou « (en cours de configuration) »** : le mot `installation` remplace le nom de la société dans le fichier ;
  - **l. 2623 (d'avant import)** et **l. 2704 (d'avant mise à jour)** : les deux formes de nom, la société dans la nouvelle ; l'ancienne forme reste reconnue ; ces sauvegardes ne se purgent jamais.
  Le **PDF** ne se commite pas dans une branche de story ; le prompt de chaque passe nomme le manuel, PDF compris et aplati (`pdftotext f.pdf - | tr '\n' ' ' | tr -s ' '`).
- **AC-9** — **Recette de montée** (`scripts/recette-montee.sh`, `docs/testing.md`) : depuis la dernière image publiée, sur une base peuplée par cette version, avec **d'anciennes sauvegardes** (ancienne forme) dans `auto/`, `pre-import` et `pre-upgrade/` ; après la mise à jour, la première rétention purge les anciennes dans l'ordre et compte les deux formes ensemble ; la liste montre la plus récente en haut ; le démarrage n'est pas refusé quand la lecture du nom échoue (R8). Journal dans `kesh-gate-logs/`.

## Tests à écrire en rouge d'abord

Les quatre premiers sont exigés par le Project Lead ; les autres couvrent R1 à R8.

1. **La purge ne supprime jamais un fichier plus récent qu'un fichier conservé** (`appliquer_la_retention`, unitaire sur un dossier temporaire). Jeu mêlé : ancienne forme, jeton `2024-immo`, jeton `zz`, jeton `installation`. Assertion : chaque instant supprimé est inférieur à chaque instant conservé (hors fichiers protégés).
2. **Les deux formes se comptent ensemble** : trois fichiers de l'ancienne forme et trois de la nouvelle, `garder = 4` → exactement les deux plus anciens supprimés, quelle que soit leur forme.
3. **Un changement de nom de société ne change ni l'ordre ni la purge** : mêmes instants, jetons `a` puis `b` en alternance → même ordre et même ensemble supprimé qu'avec un jeton unique. Puis, en E2E : `run_once`, renommage de la société, `run_once` → rétention juste.
4. **Le plus récent est en tête de la liste** (`GET /admin/backups`) : fichiers dont le mtime est l'inverse de l'instant du nom (posé par `File::set_modified`) ; ordre attendu : l'instant du nom, décroissant.
5. **Un nom reconnu à date impossible** : ni compté ni supprimé, listé en dernier, téléchargé sous le nom du disque, réponse 200 (R5).
6. **La protection** : un `last_complete_file` à l'ancienne forme, le plus ancien de tous, est gardé, et le surplus est pris parmi les suivants dans l'ordre des instants (R6).
7. **Les expressions régulières, pour les trois types, ancienne et nouvelle forme** : acceptés : jeton de 20 caractères, jeton avec chiffres et tirets, jeton fait de chiffres, versions avec tirets (`0.17.0-rc1`) ; refusés : jeton vide, tiret initial ou final, capitales, `.partial`, chiffres en trop.
8. **Le téléchargement des quatre formes** (automatique et d'avant import, ancienne et nouvelle) → `kesh-installation-<société>-<date>-<HHMM>`, à l'heure de Zurich, tiré du nom ; l'audit garde le nom du disque.
9. **La sauvegarde d'avant mise à jour** : nom avec jeton ; lecture de la société en échec (table renommée dans la base de test, ou pool sans droit) → repli `installation`, sauvegarde écrite, démarrage non refusé ; `plus_grande_sauvegarde` voit les deux formes.
10. **Les fichiers partiels** : `supprimer_les_partiels*` nettoie un `.partial` de chaque nouvelle forme et laisse les sauvegardes intactes.
11. **Un seul jeton pour tous les écrivains** : un test compare les noms produits par l'export, le téléchargement, l'automatique, l'avant import et l'avant mise à jour pour une même société (même fonction de jeton partagée, DRY).

## Mutations à jouer

- MUT-1 : garder `noms.sort()` (ordre alphabétique) dans la rétention : le test 1 rouge (**à tuer en premier**).
- MUT-2 : ne lister qu'une seule forme dans la rétention : le test 2 rouge.
- MUT-3 : ne reconnaître que le jeton courant : le test 3 rouge.
- MUT-4 : trier la liste par mtime : le test 4 rouge.
- MUT-5 : compter ou supprimer un nom à date impossible : le test 5 rouge.
- MUT-6 : normaliser le nom protégé, ou prendre le surplus dans l'ordre alphabétique : le test 6 rouge.
- MUT-7 : accepter un jeton vide ou un tiret initial dans une expression : le test 7 rouge.
- MUT-8 : lire l'instant d'une forme avec société comme celui de l'ancienne (décalage de lecture) : les tests 1 et 8 rouges.
- MUT-9 : propager l'erreur de lecture de la société dans `run_once`, ou en refus dans la sauvegarde d'avant mise à jour : le test 9 rouge.
- MUT-10 : `plus_grande_sauvegarde` ne reconnaît que l'ancienne forme : le test 9 rouge.
- MUT-11 : calculer le jeton autrement dans un seul écrivain : le test 11 rouge.
- MUT-12 : `supprimer_les_partiels*` ne nettoie plus la nouvelle forme : le test 10 rouge.

## Manuel, API, captures, notes de version

- **Manuel** : AC-8. **`docs/api-external.md`** : à relire (la liste des sauvegardes et son ordre y sont-ils décrits ? sinon, rien).
- **Captures** : la liste *Sauvegardes sur le serveur* (nouveaux noms, la plus récente en haut), sur une base de démonstration, thème clair, dans `kesh-gate-logs/`, jointes au Dev Agent Record et au prompt de la revue de code.
- **Notes de version** : « Les sauvegardes automatiques, d'avant import et d'avant mise à jour portent le nom de la société dans leur nom. La liste et la purge se règlent sur la date du nom. Les anciens noms restent reconnus. Gardez **un dossier de sauvegardes par instance**. »

## Fichiers touchés

`crates/kesh-api/src/auto_backup.rs`, `crates/kesh-api/src/pre_upgrade_backup.rs` (et `pre_upgrade_backup/tests.rs`), `crates/kesh-api/src/routes/admin.rs` (l. 723-724), `crates/kesh-api/src/routes/backup_schedule.rs`, `crates/kesh-api/src/util.rs` (lu, étendu au besoin), `crates/kesh-api/tests/{admin_auto_backup_e2e,date_du_jour_garde}.rs`, `scripts/recette-montee.sh` (recette, si elle ne couvre pas déjà d'anciennes sauvegardes), `docs/manual/fr/admin-manual.tex`.

## Hors périmètre

Le nom téléchargé et le nom de l'export manuel (79-2a). Une purge automatique des sauvegardes d'avant import et d'avant mise à jour (aucune n'existe). Le retrait de la reconnaissance de l'ancienne forme automatique : **six mois après la release**, par une issue de dette à ouvrir par l'orchestrateur.

## Change Log

- 2026-12-03 : fiche issue du découpage de la 79-2 (décision du Project Lead du 2026-12-03 au soir), à partir du complément P3 « Q3 révisée » (sites à changer, risques R1 à R8, onze tests) et de la fiche mère. Trois points acceptés par le Project Lead : reconnaissance de l'ancienne forme permanente pour l'avant import et l'avant mise à jour, six mois pour l'automatique ; un dossier de sauvegardes par instance, au manuel ; découpage en 79-2a et 79-2b, livrées ensemble. Passe P1 suivante complète, par un modèle autre que celui de la rédaction (Sonnet).

## Décision du Project Lead du 2026-12-04 : renommage unique au démarrage

Cette décision **remplace** la reconnaissance des deux formes de nom (R1, R2, R7) et règle M1, M3 et M5 de la validation P1 (`/home/gcorbaz/devel/kesh-gate-logs/792/79-2b-validation-P1.md`).

- Au démarrage, Kesh **renomme une fois** chaque sauvegarde de l'ancienne forme dans `auto/`, `pre-import/` et `pre-upgrade/` vers la nouvelle forme, avec la société de l'instance. Le renommage se fait par `rename`, qui est atomique ; un échec est journalisé et laisse le fichier tel quel. Le démarrage ne peut jamais échouer pour cette raison.
- Ensuite, Kesh **ne reconnaît qu'une seule forme, avec la société de cette instance**. Un fichier qui porte un autre jeton est ignoré et jamais purgé : la promesse du manuel tient.
- Si le nom de la société change, le démarrage suivant renomme les sauvegardes par le même mécanisme.
- La liste affiche la **date inscrite dans le nom**, et non plus la date de modification du fichier. Le tri place la plus récente en haut.
- L'issue #1859 (retrait de la transition) devient sans objet. Elle sera fermée par l'orchestrateur, avec la preuve.
- La recette de montée dépose d'anciennes sauvegardes, puis vérifie leur renommage, leur liste et leur purge.

La fiche est à **réécrire** selon cette décision, puis à revalider depuis P1.
