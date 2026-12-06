# Prompt — revue de code P4 de la story 80-1a, passe ciblée, une lentille

Tu relis, en **passe ciblée** de `bmad-code-review` (`CLAUDE.md` § *La passe ciblée*), **le seul commit de la
remédiation de la P3** de la story 80-1a (fiche de bail, côté serveur ; Kesh, comptabilité suisse, Rust/Axum).
Une seule lentille, contexte frais, rapport en français.

## Ce que tu lis

Worktree `/home/gcorbaz/devel/kesh-80-1a`.

1. **Le commit ciblé** : `git -C /home/gcorbaz/devel/kesh-80-1a show 3b867d5e1`. Il touche le test
   `decimales_a_zeros_non_significatifs_acceptees_et_normalisees` de `crates/kesh-api/tests/leases_e2e.rs` (taux de
   référence au `PUT`) et la fiche `_bmad-output/implementation-artifacts/80-1a-fiche-de-bail.md` (Dev Agent Record :
   couverture des gates, journaux `cible-4` à `cible-6` ; Dev Notes : angle mort LOW-5 ; Change Log).
2. Pour le contexte : `crates/kesh-core/src/leases/mod.rs` (contrôle des décimales), `crates/kesh-api/src/lib.rs`
   (routes `leases` et leurs gardes de rôle), les journaux `/home/gcorbaz/devel/kesh-gate-logs/e80/80-1a/rouge-LOW1.log`,
   `vert-LOW1.log`, `controles-LOW.log`.
3. Le rapport P3 `/home/gcorbaz/devel/kesh-gate-logs/e80/80-1a/revue-P3-ciblee.md`, **après** ta propre lecture.

## Axes

1. **Le test modifié** vérifie-t-il maintenant le taux de référence au `PUT` ? La fiche dit-elle juste en écrivant que la
   mutation rougit au `POST` et ne prouve pas le `PUT` isolément ?
2. **Le Dev Agent Record réécrit** : chaque affirmation (journal, nombre de tests, échecs, commit couvert, heure) se
   lit-elle telle quelle dans les journaux cités ? Recompte depuis les journaux. Aucune entrée passée du Change Log
   n'a-t-elle été réécrite ?
3. **L'angle mort LOW-5** nomme-t-il juste les verrous (relis `accounts.rs` aux lignes citées) ?

## Interdits absolus

- **Lecture seule.** N'écris, ne modifie, ne crée aucun fichier, hormis ton rapport. Aucun fichier temporaire ;
  aucune redirection (`>`, `>>`, `tee`, `2>`, `&>`).
- Aucun `rm`, `kill`, `pkill` ; aucun `git` qui écrit.
- **Rien qui compile ou exécute** : ni `cargo`, `node`, `npm`, `python3`, `docker`, `mariadb`, `curl`, `make`,
  `bash -c`, `sed -i` ; ni **`scripts/prepare-release.sh`**, ni aucun script du dépôt ou de `kesh-gate-logs`. Aucune
  commande `gh`, aucun accès réseau.
- Permis : `git show`, `git diff`, `git log`, `git grep`, `grep`, `sed -n`, `cat`, `ls`, `find` (sans `-exec`), `wc`.
- **Toute affirmation de présence ou d'absence** s'appuie sur une sortie `grep -nF` (ou `sed -n`) copiée au rapport.

## Sévérité et rapport

CRITICAL (écriture fausse, perte de données, fuite entre sociétés), HIGH (comportement faux visible, promesse fausse
du manuel sur une règle), MEDIUM (test qui ne prouve pas ce qu'il dit, décompte faux), LOW (texte, style). Pour chaque
finding : identifiant (`T1`…), sévérité, fichier et ligne, preuve copiée, scénario, correctif.

Rapport unique : `/home/gcorbaz/devel/kesh-gate-logs/e80/80-1a/revue-P4-ciblee.md`. Il commence par le décompte
`C/H/M/L`, puis les findings, puis **la liste des axes exercés et de ceux qui ne l'ont pas été**. Un « 0 finding » sans
cette liste ne compte pas.
