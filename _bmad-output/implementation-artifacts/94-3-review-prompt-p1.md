# Prompt — revue de code P1 de la story 94-3, passe complète

Revue de code adversariale (`bmad-code-review`), contexte frais, en français, de la story 94-3 (#438, #1031, #1518, #1554, #1742) : regroupement de code du frontend (téléchargements, lecteurs de PDF, montants, instants).

## À lire

Worktree `kesh-94-3`, branche `story/94-3-frontend-dette-composants`. Diff : `git diff ac736a871..98cc98142`. Fiche `94-3-frontend-dette-composants.md`. Règles : `CLAUDE.md`. Journaux et captures : `kesh-gate-logs/e94/94-3/`.

La promesse de la story : **aucun montant, date, texte ni nom de fichier affiché ne change** ; seul l'instant de libération d'une URL de téléchargement change.

## Axes, chacun à déclarer exercé ou non exercé

1. Équivalence : pour chaque fonction retirée ou déléguée, compare l'ancienne et la nouvelle sur toutes ses entrées (nul, vide, illisible, négatif, zéro, quatre décimales, grand montant ; instant avec ou sans fuseau). Un repli a-t-il changé ? Un appelant recevait-il autre chose ?
2. Téléchargements : libération à cinq secondes, `finally`, ancre, échec réseau, deux téléchargements de suite, gros fichier ; `pain.001` et sauvegarde compris. `Content-Disposition` : même lecture qu'avant pour chaque appelant.
3. `isExpired` : le sens change-t-il autour de minuit ou du changement d'heure ?
4. Inventaire clos : reste-t-il une copie non déclarée de ce que la story dit unique ? Angles morts écrits ?
5. Tests : mocks passés à `importOriginal` sans masquer un appel réel ; assertions affaiblies ; tests à vide ; mutations crédibles.
6. Dépendances : `shared/` n'importe aucun `features/` ; pas d'import circulaire.
7. Manuel (`docs/manual/`, `.tex` et PDF aplati par `pdftotext f - | tr '\n' ' ' | tr -s ' '`) : la story dit qu'aucune règle visible ne change ; confirme-le.
8. La fiche dit-elle vrai : décomptes, écarts, File List, notes de version, texte de fermeture des cinq issues (chacune entièrement réglée) ?

## Interdits

Lecture seule ; seul fichier écrit : `kesh-gate-logs/e94/94-3/revue-P1.md`. Aucun `git` qui écrit, `gh`, réseau, `cargo`, `npm`, `node`, `python`, `docker`, `make`, `sed -i`, ni script du dépôt, `scripts/prepare-release.sh` compris. Toute affirmation de présence ou d'absence s'appuie sur une sortie `grep -nF` ou `sed -n` citée.

## Sévérités et réponse

CRITICAL, HIGH (montant, date ou fichier changé pour l'utilisateur), MEDIUM, LOW ; un cas rare sans effet sur les comptes ni les données est au plus LOW. Réponse en moins de 30 lignes : décompte C/H/M/L, findings avec preuve et correctif, axes exercés ou non.
