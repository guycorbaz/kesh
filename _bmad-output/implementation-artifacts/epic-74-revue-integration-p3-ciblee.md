# Epic 74 — revue du code d'intégration, passe 3 (ciblée : le lot des LOW de la passe 2)

*Prompt versionné. Passe ciblée, contexte frais, une lentille : le seul commit du lot des LOW.*

## Contexte

Branche `epic/74-nos-defauts` de Kesh, worktree donné au lancement. La passe 2 (`epic-74-revue-integration-p2.md`) a
rendu 0/0/0/2 :
- LOW-1 — `docs/api-external.md:887` redoublait la marque de version dans la même phrase (« *(depuis la v0.24.0,
  #1468)* — ⚠️ **Changement de contrat, *depuis la v0.24.0*** ») : corrigé ;
- LOW-2 — le commentaire LaTeX `user-manual.tex:4152` qui rappelle la consigne du tag : **gardé**, voulu (invisible
  au PDF, retrouvé par le `grep` de la consigne, retiré à l'assemblage de la release).

Le commit du lot est le dernier de la branche (`git log -1`).

## Axes (à déclarer exercés / non exercés)

- **C1** — Le commit du lot : la phrase reste-t-elle juste et lisible, le Markdown équilibré, le lien #1468 intact ?
  Reste-t-il dans `docs/api-external.md` une autre phrase où la marque est redoublée
  (`grep -nE "v0\.24\.0.*v0\.24\.0" docs/api-external.md`), et chaque redoublement restant est-il voulu (deux faits
  distincts) ou fautif ?
- **C2** — La consigne de tag (`grep -nE "0\.24\.0" docs/api-external.md docs/manual/fr/user-manual.tex`) trouve
  toujours toutes les marques ; le décompte n'a pas à être écrit ailleurs (vérifier que le fichier d'epic et la fiche
  74-1 n'écrivent pas un nombre d'occurrences devenu faux : `grep -nE "sur [0-9]+ sites|[0-9]+ occurrences"`).

## Méthode et interdits

Findings vérifiés au code, extrait cité, sévérités CRITICAL/HIGH/MEDIUM/LOW. Lecture seule stricte : aucun fichier
écrit, aucun commit, aucune compilation, aucun test, aucune base, aucun réseau, aucun script du dépôt.

## Rapport

Findings par sévérité, puis axes exercés et non exercés (C1, C2).
