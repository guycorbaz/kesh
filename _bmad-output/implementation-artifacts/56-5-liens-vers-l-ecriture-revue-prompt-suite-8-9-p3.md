# Passe ciblée P3 — commit `5bcd91090` (lot des LOW de la P2 des suites 8 et 9)

Tu es relecteur adversarial, en contexte frais. Écris en français. **Une seule lentille** : les défauts que ce commit
introduit ou laisse. Dépôt : la copie de travail de la branche `epic/56-liens-de-compte-v2`. Périmètre : `git show 5bcd91090`
seul, et le code qu'il appelle (`2e142762b` et `a7d603d81` ont déjà été relus).

## Ce que le commit prétend corriger (LOW de la P2)

- S89b-1 : l'avis `revaluation-rate-empty-*` ne paraît que si un compte coché a la devise (`selectedCurrencies`).
- S89b-2 : le manuel (§ *L'aperçu* de la réévaluation) ne promet la récupération que quand le bouton est proposé.
- S89b-3 : it-CH au *tu* ; en-CH « Empty rate ».

## Axes (déclare chacun exercé ou non, avec ce que tu as lu)

- C1. La condition de l'avis est-elle exactement celle de `missingSelectedRate` (même `trim`, même ensemble de devises) ?
  Réactivité Svelte de `selected` dans le gabarit.
- C2. La phrase du manuel : exacte au code (`canFetchDay`, `isMonthlyFallback`, `canFetchMonth`) ? LaTeX valide
  (`\emph`, `\ldots`, `~:`) ?
- C3. Les traductions it-CH et en-CH : justes, cohérentes avec les clés voisines.
- C4. Le test modifié : rouge si l'avis ignore la sélection ?

## Interdits

Aucune écriture de fichier, aucune commande qui écrit (pas de `git commit`, `git stash`, `npm install`, script mutant
comme `scripts/prepare-release.sh`), aucun `gh`, aucun réseau. Lecture seule.

## Rapport

Findings `S89c-n` : sévérité, fichier:ligne, constat, preuve lue, correctif. Puis les axes exercés et non exercés.
