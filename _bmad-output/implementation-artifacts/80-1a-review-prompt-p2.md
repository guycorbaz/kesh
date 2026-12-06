# Prompt — revue de code P2 de la story 80-1a, passe complète

Tu fais la **revue de code P2** (`bmad-code-review`, adversariale, contexte frais) de la story 80-1a : la fiche de
bail côté serveur (Kesh, comptabilité suisse ; Rust/Axum, SQLx, MariaDB). Rapport en français.

La P1 (Opus) a rendu 0/0/0/10 ; ses LOW ont été corrigés en un lot par le commit `2f2d466b3`, qui touche du code de
production dans deux crates (`kesh-core` : normalisation des décimales ; `kesh-api` : `vatRate` dans la liste). Une
passe ciblée ne suffit donc pas (`CLAUDE.md` § *La passe ciblée*) : tu relis **toute la story**, avec une attention
particulière à ce dernier commit.

## Ce que tu lis

Worktree `/home/gcorbaz/devel/kesh-80-1a`, branche `story/80-1a-fiche-de-bail`.

1. La fiche `_bmad-output/implementation-artifacts/80-1a-fiche-de-bail.md` : critères d'acceptation, décisions (F1 à
   F15, Q-1 à Q-3), Dev Notes, Change Log.
2. Le diff de la story : `git -C /home/gcorbaz/devel/kesh-80-1a diff main...HEAD -- crates docs` ; le dernier commit :
   `git show 2f2d466b3`.
3. Le rapport P1 `/home/gcorbaz/devel/kesh-gate-logs/e80/80-1a/revue-P1.md`, **après** ta propre lecture.

## Axes

1. **Comptes et données** : une écriture, un loyer, un compte de produit ou un taux de TVA peut-il être enregistré faux,
   ou un bail d'une société lu ou modifié depuis une autre (portée par `company_id`) ? Concurrence (`version`,
   `FOR UPDATE`), archivage, réactivation.
2. **Migration** (`crates/kesh-db/migrations/`) : `CLAUDE.md` § *Migration breaking policy* P1 à P8 — audit
   d'idempotence, couplage positionnel, triage des backfills, squash `test-schema`, sauvegarde et import.
3. **Le commit `2f2d466b3`** : `normalize()` avant le contrôle des décimales (un loyer `100.500` est-il accepté et
   stocké juste ? une valeur négative, nulle, en notation exponentielle ?) ; `vatRate` dans `LeaseListItem` (nom JSON,
   valeur, test qui le fige) ; TVA revalidée à chaque `PUT`.
4. **Pattern d'erreurs** : codes `LEASE_*` constants, `details` conformes au guide de l'API ; aucun `unreachable!()`.
5. **Tests** : chaque test peut-il rougir sur ce qu'il annonce ? Les mutations citées au Dev Agent Record tiennent-elles ?
6. **Documentation contre code** : `docs/api-external.md` (routes `leases`) et le manuel (`docs/manual/`, `.tex` ; le
   PDF n'est pas régénéré sur la branche) — toute règle visible (refus, bornes, droits) y figure-t-elle, et rien n'y
   promet ce que le code ne fait pas ?
7. **La fiche dit-elle vrai** : décomptes, gates affirmés (T5 est annotée : gates distants à relever), File List.

## Interdits absolus

- **Lecture seule.** N'écris, ne modifie, ne crée aucun fichier, hormis ton rapport. Aucun fichier temporaire ;
  aucune redirection (`>`, `>>`, `tee`, `2>`, `&>`).
- Aucun `rm`, `kill` ; aucun `git` qui écrit (`commit`, `checkout`, `reset`, `stash`, `worktree add`, `push`…).
- **Rien qui compile ou exécute** : ni `cargo`, `node`, `npm`, `python3`, `docker`, `mariadb`, `sqlx`, `curl`, `make`,
  `bash -c`, `sed -i` ; ni **`scripts/prepare-release.sh`**, ni aucun script du dépôt ou de `kesh-gate-logs`. Aucune
  commande `gh`, aucun accès réseau.
- Permis : `git show`, `git diff`, `git log`, `git grep`, `grep`, `sed -n`, `cat`, `ls`, `find` (sans `-exec`), `wc`.
- **Toute affirmation de présence ou d'absence** s'appuie sur une sortie `grep -nF` (ou `sed -n`) copiée au rapport.

## Sévérité et rapport

CRITICAL (écriture ou solde faux, perte de données, fuite entre sociétés, migration breaking sans bump), HIGH
(comportement faux visible, promesse fausse de la documentation sur une règle), MEDIUM (comportement faux sans effet
sur les comptes, test qui ne prouve pas ce qu'il dit, manquement P5 à P7), LOW (texte, style, angle mort mineur). Un
cas rare qui ne fausse ni les comptes ni les données est au plus LOW (`CLAUDE.md` § *Les cas rares s'écrivent*).
Pour chaque finding : identifiant, sévérité, fichier et ligne, preuve copiée, scénario, correctif.

Rapport unique : `/home/gcorbaz/devel/kesh-gate-logs/e80/80-1a/revue-P2.md`. Il commence par le décompte `C/H/M/L`,
puis les findings, puis **la liste des axes exercés et de ceux qui ne l'ont pas été**. Un « 0 finding » sans cette
liste ne compte pas.
