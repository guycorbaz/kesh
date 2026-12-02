# Story 76-4-manuel-restauration : Le test de restauration périodique a un critère qui se peut vérifier (#709)

Status: drafted — D1 tranchée ; **passe P2 de validation requise** (la P1 a rendu deux MEDIUM, corrigés ci-dessous)

<!-- Fiche écrite par bmad-create-story le 2026-12-02 (Sonnet 5.5). Validation P1 le 2026-12-02. -->

## Story

En tant qu'**administrateur qui tient le test annuel de restauration** (OLICo art. 10 al. 1),
je veux **un critère de réussite que la procédure peut atteindre**, non l'« empreinte SHA-256 identique » de l'export de souveraineté qu'aucune restauration ne peut produire,
afin de **pouvoir consigner un procès-verbal de test sans mentir ni échouer d'avance**.

- Issue : [#709](https://github.com/guycorbaz/kesh/issues/709) (P3, `documentation`). **Epic 76**, release du **vendredi 2026-12-04** (coupure le jeudi 2026-12-03 au soir).
- **Manuel d'administration seulement. Aucun code, aucune migration, aucune clé i18n.** Si la mesure de la tâche 1 révèle un défaut du code (une table qui diffère sans raison), il sort en issue propre, non dans cette story.
- Modules (un) : `docs/manual/fr` (`admin-manual.tex`). Pas de manuel DE/IT/EN (README seulement). Le PDF ne se commite pas dans la branche ; il se régénère à la release.

## Constats relus au code et au manuel (worktree à `60cf50514`, 2026-12-02)

- **Pas déjà corrigée.** `docs/manual/fr/admin-manual.tex:1916-1931`, § *Test de restauration périodique* : l'étape 3 (`:1923`) exige qu'un export ZIP de souveraineté de l'instance de test ait un SHA-256 « **identique** à celui généré sur l'instance de production avant la sauvegarde ». Le paragraphe `:1931` l'avoue : la répétition de clôture « **ne remplace pas** ce test tant que son critère n'est pas tranché (question ouverte, issue GitHub #709) ».
- **Le critère est impossible, et le code le dit.** `crates/kesh-api/src/exports/metadata.rs:40-56` : `metadata.json` porte `exportDate` (la date de l'export) ; `tables` est un `BTreeMap<nom, {rowCount, sha256}>` (empreinte **par table**, CSV). Le journal d'audit de l'instance restaurée porte l'import et les connexions qui ont suivi (`audit_log` est une table de l'export, `exports/global.rs:155`).
- **Le critère de remplacement existe déjà, ailleurs dans le même manuel.** `admin-manual.tex:2124-2137` (§ *Répéter une clôture sur une copie*, paragraphe *L'export de souveraineté de la copie*) : empreinte **de chaque table** par `unzip -p … metadata.json | jq`, `diff` des deux listes ; attendu : **une seule différence, `audit_log.csv`** ; toute autre différence est une anomalie de la restauration **ou** la trace d'une écriture intercalée. `:2003` impose **aucune écriture** entre les deux exports de la production.
- **Quatre endroits portent le critère impossible ou la question ouverte** : `:1923` (l'étape 3), `:1931` (« critère non tranché, issue GitHub #709 »), `:2137` (fin du paragraphe de la comparaison, `\keshAttention`, « issue GitHub #709 ») et `:2147` (paragraphe *Le procès-verbal* de la répétition, « issue GitHub #709 ») ; `:2489` (Synology) renvoie au test par `\S\ref{sec:test-restauration}`, sans changement. `grep -n "709" docs/manual/fr/*.tex` rend trois lignes citant l'issue (1931, 2137, 2147), et c'est tout (relu à la validation P1 : la mention d'un `:2995` portant le jeton dans un autre numéro était fausse). Les phrases « demande une empreinte **identique** » (`:1931`, `:2137`) se réécrivent aussi, pas seulement le renvoi à l'issue.
- **Les clés du `metadata.json` de l'export sont des noms de fichier** (`accounts.csv`, `company.csv`, `audit_log.csv` : `exports/global.rs:436-557`), non des noms de table ; celles du manifeste de la sauvegarde sont des noms de **table** (`companies`, `accounts`…), au nombre de 45, dont 14 que l'export ne porte pas (`TABLES_HORS_EXPORT` : `users`, `api_keys`, compteurs, tables MCP…). Le repli (D1.2) ne se compare donc pas clé à clé : il faut une correspondance (`company.csv` ↔ `companies`, `<nom>.csv` ↔ `<nom>`) et la restriction aux tables exportées.
- **L'export crée deux lignes quand elles manquent** (`global.rs:340,349` : `get_or_create_default` de `company_invoice_settings` et `company_dunning_settings` ; le manuel le dit déjà `:1937`) : sur une sauvegarde automatique prise avant tout export, l'export de la copie les crée, et leur `rowCount` dépasse celui du manifeste de 1 chacun. Ce sont des exceptions **attendues** du repli, à écrire au manuel avec leur raison.
- **Une installation porte une société** (`admin-manual.tex:1116`) : l'export, scopé par société (`global.rs:122`), et la sauvegarde, de toute l'instance, portent donc les mêmes lignes ; la comparaison des `rowCount` n'a pas de biais de périmètre.
- **Le cas sans export de production pris au moment de la sauvegarde** (le test annuel restaure « la sauvegarde la plus récente », `:1922`, souvent une sauvegarde automatique) n'est **dit nulle part**. Le manifeste d'un `.keshbackup` porte, lui, `tables: { <nom>: { rowCount, sha256 } }` (`crates/kesh-api/src/admin_backup/manifest.rs:39-56`) — mais son `sha256` est celui du **NDJSON** de la sauvegarde, **non** celui du CSV de l'export : les deux empreintes ne se comparent pas ; les **`rowCount`**, oui, en principe.

## Décisions

- **D1 — décision du Project Lead du 2026-12-02** : le critère retenu est **le nombre de lignes et l'empreinte de chaque table** de l'export, **`audit_log` exceptée**, comme pour la répétition de clôture. **Le repli sur les `rowCount` du manifeste est accepté s'il se vérifie sur une instance jetable** (tâche 2). La clause « sans arbitrage au jeudi soir, la story sort » est **caduque** : l'arbitrage est rendu.

## Rappel de la proposition D1 (retenue)

Ce qu'on présente comme **contrôle au sens de l'OLICo** relève du Project Lead. Proposition de la fiche, retenue :

1. **Critère principal** (production exportée juste avant la sauvegarde, sans écriture intercalée) : celui de la répétition, **repris** à l'étape 3 — empreinte et nombre de lignes de **chaque table** du `metadata.json` identiques, **`audit_log` exclue** ; l'écart attendu et seul admis est `audit_log`.
2. **Critère de repli** (pas d'export de production au moment de la sauvegarde) : le **nombre de lignes** de chaque table de l'export de l'instance restaurée **égale le `rowCount` du manifeste** de la sauvegarde restaurée, `audit_log` exclue ; et l'on **le dit** : ce contrôle est **plus faible** (il ne prouve pas le contenu), et le procès-verbal le consigne ainsi. *À confirmer par la mesure de la tâche 1* : si des tables sont réécrites à l'import (l'administrateur provisoire de `/setup`, par exemple), la liste des tables exceptées s'écrit au manuel d'après la mesure, non d'après la supposition.
3. **Ce que le test n'établit pas** : la lisibilité des pièces (`files/`) se contrôle par le bilan de l'import (pièces annoncées = restaurées, aucune manquante : `:2110`), déjà écrit ; le test annuel le **cite**, il ne le refait pas.
4. **La répétition de clôture** garde son propre procès-verbal ; le critère étant validé, elle **peut tenir lieu** du test annuel (retrait des **trois** « ne remplace pas » : `:1931`, `:2137`, `:2147`).

Si la mesure de la tâche 2 ne confirme pas le repli, **il ne s'écrit pas** au manuel : la story livre le critère principal seul, dit que sans export de production pris avant la sauvegarde le test annuel ne peut pas établir l'intégrité des tables, et ouvre l'issue du repli (décision du Project Lead : « accepté s'il se vérifie »).

## Critères d'acceptation (sur la proposition ci-dessus)

- **AC1 — L'étape 3 se peut faire.** `admin-manual.tex:1923` ne demande plus un SHA-256 **identique** de l'archive ; elle décrit le critère principal (D1.1) **et** son repli (D1.2), avec la commande `jq`/`diff` de la répétition **reprise par renvoi** (`\S\ref{sec:repetition-cloture}`, paragraphe *L'export de souveraineté de la copie*), non recopiée (DRY). **Mais cette commande n'est exécutable que si ses prérequis sont posés** : elle lit `$COPIE/telechargements/souverainete-production.zip` et `souverainete-copie.zip` et écrit `empreintes-*.txt` à côté, `COPIE` n'étant défini que dans la répétition (`:1983`), avec `unzip` et `jq` (`:1966`). L'étape 3 dit donc, en une phrase : définir `COPIE` comme un dossier contenant les deux archives sous ces deux noms, avoir `unzip` et `jq`, puis lancer la commande du paragraphe cité, dont la lecture (« deux lignes, même `N` non nul ; une seule différence, `audit_log.csv` ») s'applique telle quelle.
- **AC2 — Les conditions du critère principal.** Le manuel dit : l'export de production se prend **avant** la sauvegarde, **sans aucune écriture entre les deux** (ni saisie, ni clé d'API, ni premier téléchargement d'un PDF de facture), et se **conserve** avec la sauvegarde.
- **AC3 — Le repli.** Le cas « pas d'export de production » est écrit (D1.2) avec sa **faiblesse**, et le procès-verbal le **consigne** (« critère principal » ou « repli »). Le manuel donne **la commande exécutable** du repli (correspondance noms de fichier de l'export / noms de table du manifeste, restreinte aux tables exportées ; lecture du `manifest.json` de `source.keshbackup`) **et** la liste des exceptions mesurées : `audit_log`, et `company_invoice_settings` et `company_dunning_settings` si l'export de la copie les a créées. Commande **jouée telle qu'écrite** à la tâche 2 (copiée du manuel, non réécrite).
- **AC4 — Plus de question ouverte.** Les trois renvois à « #709 » / « critère non tranché » (`:1931`, `:2137`, `:2147`, et ceux que `git grep -n "709\|pas tranché" docs/manual/` relèverait en plus) sont réécrits selon l'arbitrage, ainsi que les phrases « empreinte **identique** » de `:1931` et `:2137` ; **zéro** ne reste, `.tex` **et** PDF aplati.
- **AC5 — Une mesure, non une supposition.** La procédure écrite a été **jouée** (tâche 1) ; les écarts constatés (tables autres qu'`audit_log`) sont **dans le manuel** ou en issue.
- **AC6 — Notes de version.** « Le manuel d'administration décrit, pour le test de restauration périodique, un critère de réussite qui peut se vérifier : l'empreinte de chaque table de l'export, `audit_log` exceptée (#709). »

## Tâches

1. **Mesure** (instance jetable, port 3764, bases `kesh_764` / `kesh_e2e_764`, **jamais le NAS** ni `~/kesh/`) : peupler une base de démonstration, produire l'export de souveraineté puis le `.keshbackup`, restaurer sur une seconde instance, produire l'export, comparer table par table. Consigner au Dev Agent Record **la liste exacte des tables qui diffèrent** et le nombre de lignes de `audit_log`.
2. **Mesure du repli** : comparer les `rowCount` du `manifest.json` de la sauvegarde aux `rowCount` de l'export restauré ; consigner les tables qui divergent et pourquoi.
3. **Rédaction** (AC1 à AC4) ; `make fr` dans `docs/manual/` pour **contrôler la compilation**, sans commiter les PDF.
4. **Relecture manuel contre code, PDF compris** : `pdftotext docs/manual/fr/admin-manual.pdf - | tr '\n' ' ' | tr -s ' '` puis `grep -n "709"` sur le `.tex` et sur le texte aplati du PDF **régénéré** (hors dépôt).

## Mutations / tests

Aucun code ; **pas de test rouge**. Le contrôle est la tâche 1 : la commande de comparaison, rejouée sur une table volontairement altérée de la copie (une ligne ajoutée à `contacts` par SQL **sur l'instance jetable**), **doit** montrer la différence — preuve que le critère n'est pas vacuant (silence du `diff` sur deux fichiers vides : déjà gardé par le manuel `:2137`). Consigné au Dev Agent Record.

## Recette visuelle

Aucun contrôle visible de l'interface touché : pas de capture ; **le PDF compilé** (pages du § *Test de restauration périodique*) est la pièce, rangée dans `kesh-gate-logs/e76/76-4/`.

## Notes de version

Voir AC6.

## Ressources

Worktree `/home/gcorbaz/devel/kesh-76-4`, branche `story/76-4-manuel-restauration`, port **3764**, base `kesh_764`, base E2E `kesh_e2e_764` (aucune suite Playwright : manuel seul ; elle ne tourne que si du code est touché). Gate : `make fr` compile ; aucun gate Rust ni frontend (aucun code exécutable touché, CLAUDE.md § Test Locally First).

## Dev Notes

- **Rien d'écrit sur la base ni dans `~/kesh/` du NAS** : la mesure se joue sur une installation jetable (`scripts/recette-montee.sh` donne le gabarit).
- Le critère touche à ce qu'on appelle un contrôle de l'OLICo : **ne pas affirmer au manuel que Kesh « satisfait » l'article**, seulement ce que la procédure établit.
- Garder `sec:test-restauration` (renvoyé depuis plusieurs sections).

## Change Log

- 2026-12-02 : fiche créée, statut `drafted` ; D1 (critère principal et repli) en attente du Project Lead.
- 2026-12-02 : D1 tranchée par le Project Lead (critère : lignes et empreinte de chaque table, `audit_log` exceptée ; repli accepté s'il se vérifie). Validation P1 (Sonnet 5.5) : voir ci-dessous.

## Validation P1 (2026-12-02, Sonnet 5.5, contexte frais)

**Décompte : 2 MEDIUM, 3 LOW. Statut maintenu à `drafted` : les MEDIUM appellent une passe P2 (Opus, selon la règle d'alternance) après correction.**

- **MEDIUM-1 (corrigé)** : le repli n'était pas exécutable tel que décrit. Les clés du `metadata.json` de l'export sont des noms de fichier (`accounts.csv`), celles du manifeste des noms de table, et le manifeste porte 14 tables que l'export ne porte pas ; l'export crée en outre `company_invoice_settings` et `company_dunning_settings` si elles manquent (écart de 1 sur le `rowCount`). AC3 exige la commande exécutable, la correspondance et les exceptions mesurées ; la clause de repli est conditionnée à la mesure.
- **MEDIUM-2 (corrigé)** : AC1 « reprise par renvoi » ne suffisait pas : la commande de la répétition suppose `$COPIE`, deux noms d'archives et `unzip` / `jq`, posés seulement dans la répétition. L'étape 3 doit poser ces prérequis.
- **LOW-1 (corrigé)** : « quatre » renvois, il y en a trois ; la mention de `:2995` était fausse (grep `709` : 1931, 2137, 2147 seulement).
- **LOW-2 (corrigé)** : les phrases « identique » de `:1931` et `:2137` sont à réécrire, pas seulement les renvois à l'issue.
- **LOW-3 (corrigé)** : clause « sans arbitrage, la story sort » devenue caduque.
- **Confirmés au code et au manuel** : le critère existe au manuel (`admin-manual.tex:2124-2137`, `rowCount` et `sha256` de chaque table par `jq`, `diff`, seule différence admise `audit_log.csv`) ; l'étape 3 exige bien l'empreinte identique (`:1923`) ; `exportDate` dans `metadata.json` ; une installation porte une société (pas de biais de périmètre) ; `:2003` (aucune écriture entre les deux exports) ; `sec:test-restauration` renvoyé de `:2489` ; l'export d'une copie écrit dans `audit_log` seul parmi les tables comparées, hors les deux réglages ci-dessus.
- **Axes exercés** : constats contre code (`exports/global.rs`, `metadata.rs`, `admin_backup/manifest.rs`) et manuel FR (`.tex`) ; exécutabilité des commandes lues ligne à ligne ; AC et tâches ; cohérence avec la décision du Project Lead ; non-vacuité du contrôle (altération d'une table).
- **Axes non exercés** : exécution des commandes (aucune instance jetable lancée ici : c'est la tâche 1) ; PDF aplati (non régénéré) ; déterminisme du CSV d'une table à l'autre après restauration (identifiants, horodatages : à mesurer à la tâche 1, qui consigne les tables qui diffèrent) ; manuels DE/IT/EN (README seulement).
