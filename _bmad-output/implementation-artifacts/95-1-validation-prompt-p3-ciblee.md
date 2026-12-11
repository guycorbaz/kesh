# Story 95-1 — validation de la fiche, P3 (passe ciblée)

- **Modèle : Sonnet** (P2 : Haiku). Contexte frais, une seule lentille, sur le seul commit de remédiation de la P2.
- **Interdits** : n'écrire aucun fichier ; ni `git commit`, `push`, `checkout`, `stash`, ni `cargo`, `npm`, `make`, ni `scripts/prepare-release.sh` ou autre script qui écrit ; aucun sous-agent ; aucune écriture sur GitHub.
- **Ne se rejugent pas** : D1 et D2 (Guy) ; Q2 (`kesh-db` ne compte pas pour deux commentaires).

## Axes

1. Chaque chemin et numéro de ligne ajouté ou changé par le commit, lu au code.
2. **K3** : inventaire clos des sites des trois textes (`k3-missing`, `k3-ends-before`, `k3-no-balance-statement`) dans les catalogues, les replis et les tests ; aucun site hors de T4.
3. **Manuel** : jouer le `grep` de T5 sur `docs/manual/fr/chapitres` et dire si une phrase rendue fausse par la story manque à AC8 ; PDF aplati (`pdftotext docs/manual/fr/user-manual.pdf - | tr '\n' ' ' | tr -s ' '`).
4. Cohérence des AC, des tâches, des fichiers touchés et du Change Log ; aucune contradiction laissée (`Doute`, `Q2`).

## Forme

Décompte C/H/M/L, ligne lue citée, MEDIUM ou plus avec conséquence réelle prouvée, axes **exercés et non exercés** obligatoires même à 0 finding.
