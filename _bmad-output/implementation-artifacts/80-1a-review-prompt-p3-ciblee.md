# Prompt — revue de code P3 de la story 80-1a, passe ciblée, une lentille

Tu relis, en **passe ciblée** de `bmad-code-review` (`CLAUDE.md` § *La passe ciblée*), **le seul commit de la
remédiation des LOW de la P2** de la story 80-1a (fiche de bail, côté serveur ; Kesh, comptabilité suisse, Rust/Axum).
Une seule lentille, contexte frais, rapport en français.

## Ce que tu lis

Worktree `/home/gcorbaz/devel/kesh-80-1a`.

1. **Le commit ciblé** : `git -C /home/gcorbaz/devel/kesh-80-1a show 34ff86ba4`. Il touche un test
   (`crates/kesh-api/tests/leases_e2e.rs`, `decimales_a_zeros_non_significatifs_acceptees_et_normalisees`), le manuel
   d'administration (`docs/manual/fr/chapitres/administration/premier-demarrage.tex`, tableau des rôles) et la fiche
   (`_bmad-output/implementation-artifacts/80-1a-fiche-de-bail.md` : Change Log, Dev Agent Record, Dev Notes).
2. Pour le contexte : `crates/kesh-core/src/leases/mod.rs` (contrôle des décimales), `crates/kesh-api/src/lib.rs`
   (routes `leases` et leurs gardes de rôle), les journaux `/home/gcorbaz/devel/kesh-gate-logs/e80/80-1a/rouge-LOW1.log`,
   `vert-LOW1.log`, `controles-LOW.log`.
3. Le rapport P2 `/home/gcorbaz/devel/kesh-gate-logs/e80/80-1a/revue-P2.md`, **après** ta propre lecture.

## Axes

1. **Le test neuf** prouve-t-il ce qu'il annonce (création et `PUT`, loyer, garantie, taux de référence) ? Le journal
   rouge montre-t-il qu'il rougit pour la bonne raison ?
2. **Manuel contre code** : la phrase ajoutée au tableau des rôles est-elle exacte (qui crée, modifie, archive,
   réactive, lit les baux) ? Le `.tex` seulement ; le PDF n'est pas régénéré sur une branche de story.
3. **Les angles morts** écrits aux Dev Notes (LOW-4 à LOW-6) sont-ils vraiment sans effet sur les comptes et les données ?
4. **Le compte rendu** : décomptes (41 tests `kesh-core`, 21 `leases_e2e`) et commits couverts par chaque gate exacts ?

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

Rapport unique : `/home/gcorbaz/devel/kesh-gate-logs/e80/80-1a/revue-P3-ciblee.md`. Il commence par le décompte
`C/H/M/L`, puis les findings, puis **la liste des axes exercés et de ceux qui ne l'ont pas été**. Un « 0 finding » sans
cette liste ne compte pas.
