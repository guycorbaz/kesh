# Story 76-4-manuel-restauration : Le test de restauration périodique a un critère qui se peut vérifier (#709)

Status: drafted — **arbitrage du Project Lead attendu (D1) avant la rédaction**

<!-- Fiche écrite par bmad-create-story le 2026-12-02 (Sonnet 5.5). Validation à venir. -->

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
- **Quatre endroits portent le critère impossible ou la question ouverte** : `:1923` (l'étape 3), `:1931` (« critère non tranché, issue GitHub #709 »), `:2137` (fin du paragraphe de la comparaison, `\keshAttention`, « issue GitHub #709 ») et `:2147` (paragraphe *Le procès-verbal* de la répétition, « issue GitHub #709 ») ; `:2489` (Synology) renvoie au test par `\S\ref{sec:test-restauration}`, sans changement. `grep -n "709" docs/manual/fr/*.tex` rend trois lignes citant l'issue (1931, 2137, 2147) ; `:2995` en contient le jeton dans un autre numéro, à lire.
- **Le cas sans export de production pris au moment de la sauvegarde** (le test annuel restaure « la sauvegarde la plus récente », `:1922`, souvent une sauvegarde automatique) n'est **dit nulle part**. Le manifeste d'un `.keshbackup` porte, lui, `tables: { <nom>: { rowCount, sha256 } }` (`crates/kesh-api/src/admin_backup/manifest.rs:39-56`) — mais son `sha256` est celui du **NDJSON** de la sauvegarde, **non** celui du CSV de l'export : les deux empreintes ne se comparent pas ; les **`rowCount`**, oui, en principe.

## Décision à arbitrer (D1) — l'issue la pose, le Project Lead tranche

Ce qu'on présente comme **contrôle au sens de l'OLICo** relève du Project Lead (l'issue le dit). **Proposition de la fiche** :

1. **Critère principal** (production exportée juste avant la sauvegarde, sans écriture intercalée) : celui de la répétition, **repris** à l'étape 3 — empreinte et nombre de lignes de **chaque table** du `metadata.json` identiques, **`audit_log` exclue** ; l'écart attendu et seul admis est `audit_log`.
2. **Critère de repli** (pas d'export de production au moment de la sauvegarde) : le **nombre de lignes** de chaque table de l'export de l'instance restaurée **égale le `rowCount` du manifeste** de la sauvegarde restaurée, `audit_log` exclue ; et l'on **le dit** : ce contrôle est **plus faible** (il ne prouve pas le contenu), et le procès-verbal le consigne ainsi. *À confirmer par la mesure de la tâche 1* : si des tables sont réécrites à l'import (l'administrateur provisoire de `/setup`, par exemple), la liste des tables exceptées s'écrit au manuel d'après la mesure, non d'après la supposition.
3. **Ce que le test n'établit pas** : la lisibilité des pièces (`files/`) se contrôle par le bilan de l'import (pièces annoncées = restaurées, aucune manquante : `:2110`), déjà écrit ; le test annuel le **cite**, il ne le refait pas.
4. **La répétition de clôture** garde son propre procès-verbal ; si le Project Lead valide le critère, elle **peut tenir lieu** du test annuel (retrait des quatre « ne remplace pas »).

Si le Project Lead écarte la proposition ou la retient en partie, la fiche se **réécrit** avant la rédaction ; **sans arbitrage au jeudi 2026-12-03 au soir**, la story sort vers la release suivante (aucune rédaction « provisoire » au manuel : il décrirait un contrôle non décidé).

## Critères d'acceptation (sur la proposition ci-dessus)

- **AC1 — L'étape 3 se peut faire.** `admin-manual.tex:1923` ne demande plus un SHA-256 **identique** de l'archive ; elle décrit le critère principal (D1.1) **et** son repli (D1.2), avec la commande `jq`/`diff` de la répétition **reprise par renvoi** (`\S\ref{sec:repetition-cloture}`), non recopiée (DRY).
- **AC2 — Les conditions du critère principal.** Le manuel dit : l'export de production se prend **avant** la sauvegarde, **sans aucune écriture entre les deux** (ni saisie, ni clé d'API, ni premier téléchargement d'un PDF de facture), et se **conserve** avec la sauvegarde.
- **AC3 — Le repli.** Le cas « pas d'export de production » est écrit (D1.2) avec sa **faiblesse**, et le procès-verbal le **consigne** (« critère principal » ou « repli »).
- **AC4 — Plus de question ouverte.** Les trois renvois à « #709 » / « critère non tranché » (`:1931`, `:2137`, `:2147`, et ceux que `git grep -n "709\|pas tranché" docs/manual/` relèverait en plus) sont réécrits selon l'arbitrage ; **zéro** ne reste, `.tex` **et** PDF aplati.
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
